// When Play in 3D's world is shown, as a page opens and at the end of a trip (CameraTrial.tsx): once its land round him is all there, never while it is still
// coming. Its land is asked for only once the world is first drawn, and coming steadily it may take some seconds more (some 8 s on the owner's machine, opened
// a little way from the gate: shown at 7 s, the sky still showed through where its ground was to come, pale as snow). Only a land that has stopped coming
// is not waited for (a worker that never answers), and nothing past a while.

/** Beats in a row it must have been calm (nothing being made, nothing more asked for); s it must have been still to be given up, and drawn for at least; s at most. */
export const SHOWN = { calm: 6, stalls: 3, waits: 7, most: 30 } as const;

/** The land's own counts, as the terrain gives them (glTerrain.ts `counts`): pieces being made, tiles asked for and not come yet, pieces held. */
export type LandCounts = { made: number; missing: number; nodes: number };

/** Whether the world may be shown: its land calm and none of it missing; or still for a while, drawn long enough; or drawn for very long. */
export function landShown(s: { calm: number; missing: number; drawnFor: number; stillFor: number }): boolean {
  return (s.calm > SHOWN.calm && s.missing === 0) || (s.drawnFor > SHOWN.waits && s.stillFor > SHOWN.stalls) || s.drawnFor > SHOWN.most;
}

/** How long its land has been still, s: nothing more made, asked for or held since. */
export class LandWatch {
  private seen = '';
  private since = 0;
  step(counts: LandCounts | undefined, now: number): number {
    const seen = counts ? `${counts.made}/${counts.missing}/${counts.nodes}` : '';
    if (seen !== this.seen) [this.seen, this.since] = [seen, now];
    return (now - this.since) / 1000;
  }
}
