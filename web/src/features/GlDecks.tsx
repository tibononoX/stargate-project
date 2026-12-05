// The sky's cloud decks on the graphics card (lib/glDecks.ts): a canvas over the sky down to the horizon, drawn on
// the game clock's beat (lib/frameClock.ts), no oftener than the decks visibly move (lib/skyDecks.ts deckRate).
import { memo, useEffect, useRef } from 'react';
import { DeckRenderer, type DeckFrame } from '../lib/glDecks.ts';
import { deckRate } from '../lib/skyDecks.ts';
import { UP } from '../lib/skyProjection.ts';
import { useGlCanvas } from './useGlCanvas.ts';

export const GlDecks = memo(function GlDecks({ frame, width, horizon, viewportWidth, onLost }: { frame: DeckFrame; width: number; horizon: number; viewportWidth: number; onLost?: () => void }) {
  const holder = useRef<HTMLDivElement>(null);
  const latest = useRef({ frame, rate: 4 });
  // Overhead, a radian of the sky is half the horizon's height (lib/skyProjection.ts).
  latest.current = { frame, rate: deckRate(frame.decks, (horizon * UP) / 2) };
  const renderer = useGlCanvas(holder, DeckRenderer.create, (r, now) => r.draw(now, latest.current.frame, latest.current.rate), 'cloud decks', onLost);
  useEffect(() => {
    renderer.current?.place(width, horizon, viewportWidth, window.devicePixelRatio || 1);
  }, [width, horizon, viewportWidth]);
  return <div ref={holder} className="scene-layer scene-decks-gl" aria-hidden="true" />;
});
