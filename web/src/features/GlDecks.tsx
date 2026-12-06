// The sky's cloud decks on the graphics card (lib/glDecks.ts): a canvas over the sky down to the horizon, drawn on
// the game clock's beat (lib/frameClock.ts), no oftener than the decks visibly move. `picked` goes up as something is
// picked by hand (another world, weather or moment): drawn at once, else the clouds change gently. `rush`: the time as it is
// moved by hand, the clouds going along (lib/rush.ts).
import { memo, useEffect, useRef } from 'react';
import { DeckRenderer, type DeckFrame } from '../lib/glDecks.ts';
import type { Rush } from '../lib/rush.ts';
import { madeWith, useGlCanvas } from './useGlCanvas.ts';

export const GlDecks = memo(function GlDecks({ frame, picked, rush, width, horizon, viewportWidth, onLost }: { frame: DeckFrame; picked: number; rush: Rush | null; width: number; horizon: number; viewportWidth: number; onLost?: () => void }) {
  const holder = useRef<HTMLDivElement>(null);
  const latest = useRef({ frame, picked, rush });
  latest.current = { frame, picked, rush };
  const size = useRef({ width, horizon, viewportWidth });
  size.current = { width, horizon, viewportWidth };
  const place = (r: DeckRenderer) => r.place(size.current.width, size.current.horizon, size.current.viewportWidth, window.devicePixelRatio || 1);
  const renderer = useGlCanvas(holder, madeWith(DeckRenderer.create, place), (r, now) => r.draw(now, latest.current.frame, latest.current.picked, latest.current.rush), 'cloud decks', onLost);
  useEffect(() => {
    if (renderer.current) place(renderer.current);
  }, [width, horizon, viewportWidth]);
  return <div ref={holder} className="scene-layer scene-decks-gl" aria-hidden="true" />;
});
