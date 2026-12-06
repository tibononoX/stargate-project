// The sky's cloud decks on the graphics card (lib/glDecks.ts): a canvas over the sky down to the horizon, drawn on
// the game clock's beat (lib/frameClock.ts), no oftener than the decks visibly move (lib/skyDecks.ts deckRate).
import { memo, useEffect, useRef } from 'react';
import { DeckRenderer, type DeckFrame } from '../lib/glDecks.ts';
import { deckRate } from '../lib/skyDecks.ts';
import { UP } from '../lib/skyProjection.ts';
import { madeWith, useGlCanvas } from './useGlCanvas.ts';

export const GlDecks = memo(function GlDecks({ frame, width, horizon, viewportWidth, onLost }: { frame: DeckFrame; width: number; horizon: number; viewportWidth: number; onLost?: () => void }) {
  const holder = useRef<HTMLDivElement>(null);
  const latest = useRef({ frame, rate: 4 });
  // Overhead, a radian of the sky is half the horizon's height (lib/skyProjection.ts).
  latest.current = { frame, rate: deckRate(frame.decks, (horizon * UP) / 2) };
  const size = useRef({ width, horizon, viewportWidth });
  size.current = { width, horizon, viewportWidth };
  const place = (r: DeckRenderer) => r.place(size.current.width, size.current.horizon, size.current.viewportWidth, window.devicePixelRatio || 1);
  const renderer = useGlCanvas(holder, madeWith(DeckRenderer.create, place), (r, now) => r.draw(now, latest.current.frame, latest.current.rate), 'cloud decks', onLost);
  useEffect(() => {
    if (renderer.current) place(renderer.current);
  }, [width, horizon, viewportWidth]);
  return <div ref={holder} className="scene-layer scene-decks-gl" aria-hidden="true" />;
});
