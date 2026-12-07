// What the gate's wormhole is doing (lib/vortex.ts): the server's gate, by its clock, or one shown by hand (the scene
// viewer's and the editor's "Gate open"): ticked, it opens as a real one does, unticked it closes; found ticked, it is open.
import type { GateState } from '@stargate/shared';
import { useEffect, useRef, useState } from 'react';
import { serverNow } from '../../lib/store.ts';
import { OPEN_AT, VORTEX_DEFAULTS, clearOf, passageOf, type Passage, type Vortex } from '../../lib/vortex.ts';
import { webgl2Available } from '../useGlCanvas.ts';
import { OPEN } from './EventHorizon.tsx';

export type Wormhole = {
  passage: Passage;
  /** The art's own flat disc shows (under the event horizon, or instead of it without WebGL2). */
  disc: boolean;
  /** People may step through. */
  ready: boolean;
  /** The opening whose vortex the scene shows. */
  vortex: Vortex | null;
};

/** Without WebGL2 the disc goes dark when the live app's did, ms from the closing. */
const DARK = 2400;
/** The art's disc comes once the foam hides it (as in the live app), and is gone before it tears, ms. */
const COMES = VORTEX_DEFAULTS.whiteAt;
const GOES = VORTEX_DEFAULTS.tearAt - 100;

/** `shown`: open or not, by hand; null: `gate`, at `now` (read again while a step of it runs). */
export function useWormhole(gate: GateState | null, shown: boolean | null, now: number): Wormhole | null {
  const byHand = useShown(shown);
  const seen = useRef<Vortex | null>(null);
  seen.current = shown === null ? clearOf(seen.current, gate) : byHand?.kind === 'opening' ? (seen.current?.at === byHand.at ? seen.current : { at: byHand.at, clear: true }) : null;
  const passage = shown === null ? passageOf(gate) : byHand;
  if (!passage) return null;
  const ms = (shown === null ? now : serverNow()) - passage.at;
  if (passage.kind === 'closing' && ms >= VORTEX_DEFAULTS.goneAt) return null;
  return {
    passage,
    disc: passage.kind === 'opening' ? ms >= COMES : ms < (webgl2Available() ? GOES : DARK),
    ready: passage.kind === 'opening' && (shown === null ? gate?.phase === 'open' : ms >= OPEN_AT),
    vortex: seen.current,
  };
}

function useShown(open: boolean | null): Passage | null {
  const [passage, setPassage] = useState<Passage | null>(open ? OPEN : null);
  const [, again] = useState(0);
  const was = useRef(open);
  useEffect(() => {
    if (was.current === open) return;
    was.current = open;
    const at = serverNow();
    setPassage(open === null ? null : { kind: open ? 'opening' : 'closing', at });
  }, [open]);
  // Drawn again as its disc comes and goes.
  useEffect(() => {
    if (!passage || passage.at === -Infinity) return;
    const steps = passage.kind === 'opening' ? [COMES, OPEN_AT] : [GOES, VORTEX_DEFAULTS.goneAt];
    const timers = steps.map((ms) => setTimeout(() => again((n) => n + 1), passage.at + ms + 10 - serverNow()));
    return () => timers.forEach(clearTimeout);
  }, [passage]);
  return passage;
}
