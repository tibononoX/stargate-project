// The aurora on the graphics card (lib/glAurora.ts): a canvas over its band of sky, drawn on the game clock's beat
// (lib/frameClock.ts) while it shows.
import { memo, useEffect, useRef } from 'react';
import { AuroraRenderer } from '../lib/glAurora.ts';
import { useGlCanvas } from './useGlCanvas.ts';

export const GlAurora = memo(function GlAurora({ color, opacity, width, top, height, onLost }: { color: string; opacity: number; width: number; top: number; height: number; onLost?: () => void }) {
  const holder = useRef<HTMLDivElement>(null);
  const latest = useRef({ color, opacity });
  latest.current = { color, opacity };
  const renderer = useGlCanvas(holder, AuroraRenderer.create, (r, now) => r.draw(now, latest.current.color, latest.current.opacity), 'aurora', onLost);
  useEffect(() => {
    renderer.current?.place(width, top, height, window.devicePixelRatio || 1);
  }, [width, top, height]);
  return <div ref={holder} className="scene-layer scene-aurora-gl" aria-hidden="true" />;
});
