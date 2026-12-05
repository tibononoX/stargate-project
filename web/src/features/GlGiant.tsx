// The gas giant's light on the graphics card (lib/glGiant.ts): a canvas boxed to it, screen-blended over the sky as
// GasGiant.tsx's light layer is, drawn on the game clock's beat (lib/frameClock.ts) after each change.
import { memo, useEffect, useRef } from 'react';
import type { Box } from '../lib/bounds.ts';
import { GiantRenderer, type GiantLight } from '../lib/glGiant.ts';
import { useGlCanvas } from './useGlCanvas.ts';

export const GlGiant = memo(function GlGiant({ box, light, onLost }: { box: Box; light: GiantLight; onLost?: () => void }) {
  const holder = useRef<HTMLDivElement>(null);
  const renderer = useGlCanvas(holder, GiantRenderer.create, (r) => r.draw(), 'giant', onLost);
  // Drawn again only when what it shows changed (the scene renders for other reasons too).
  const key = JSON.stringify([box, light]);
  useEffect(() => {
    renderer.current?.set(box, light, window.devicePixelRatio || 1);
    // What it drew from, for src/tuner/glCompare.ts (development only).
    if (import.meta.env.DEV) Object.assign(holder.current!, { giantDrawn: { box, light } });
  }, [key]);
  return <div ref={holder} className="scene-layer scene-giant" style={{ mixBlendMode: 'screen' }} aria-hidden="true" />;
});
