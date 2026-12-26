// The timings by day wait for the night, though a turn is free (docs/workflow/11, W3; the owner, 2026-12-26: "Build both"). scripts/turn.mjs starts the others by it, and
// the owner's overview tells it (rust/overview/src/read/turns.rs).

/** From this hour until that one, by this computer's clock, the timings run: on 2026-12-25 65 of them, 2 h 47 of work, waited 20 h 36 by day; that night 51 waited 1 h 44. */
export const NIGHT = [0, 7];
export const night = (at) => {
  const h = new Date(at).getHours();
  return h >= NIGHT[0] && h < NIGHT[1];
};
/** Whether a timing asked for as `t` waits for the night: not where its session told what waits for its figures (`--now`), nor the owner's own game. */
export const byNight = (t, at) => !!t.timing && !t.play && !t.because && !night(at);
/** Whether one in line waits for it still, holding nobody back meanwhile (`rests`, written in its ticket at each look): not once the owner put it first by hand. */
export const rests = (t) => !!t.rests && !t.started && t.put === undefined;
